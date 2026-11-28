//! BT20-010 Ryudamon（リュウダモン） — Digimon / Red/Black / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Beast]·[X Antibody]·[Chronicle].
//! Digivolve: Red Lv.2: Cost 1 · Black Lv.2: Cost 1.
//! [Effect] [Special Digivolution Condition] [Digivolve] Black Lv.2 w/[X Antibody] trait: Cost 0
//!   [Your Turn] When this Digimon would digivolve into [Ginryumon] or a Digimon card with the
//!     [Chronicle] trait, reduce the digivolution cost by 1.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q4292.

use crate::card_query::catalog::bt20_010 as query;
use crate::cards::prelude::*;

/// The digivolve-INTO card is named [Ginryumon] OR carries the [Chronicle] trait — the window predicate.
fn into_ginryumon_or_chronicle(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
        || crate::card_query::catalog::bt20_010::TRAIT_EXACT_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-010",
    name: "リュウダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Red, Black]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Black Lv.2 w/[X Antibody] trait: Cost 0.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            traits: &["X抗体"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_ginryumon_or_chronicle,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Lv.2 source with [X-Antibody] — pays the special cost-0 line.
    static XA2: CardDef = CardDef {
        number: "T-XA2",
        name: "ドリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain black Lv.2 source (no [X-Antibody]) — pays the regular black Lv.2 cost-1 line.
    static BLACK2: CardDef = CardDef {
        number: "T-B2",
        name: "Black2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // [Ginryumon] Champion hand target (printed: red/black Lv.3, cost 3) — name-match cost cut.
    static GINRYU: CardDef = CardDef {
        number: "T-GIN",
        name: "ギンリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CHRONICLE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &XA2, &BLACK2, &GINRYU])
    }

    // The special black-Lv.2-w/[X-Antibody] line digivolves into Ryudamon for cost 0.
    #[test]
    fn special_xa_line_is_cost_zero() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XA2"]));
        g.players[0].hand = vec!["BT20-010".into()];
        g.players[0].deck = vec!["T-B2".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // The black [X-Antibody] source matches the black-cost-1 line AND the XA-cost-0 line → the
        // engine raises a ChooseMode over the two DISTINCT costs [0, 1]; index 0 = the cheapest.
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT20-010")
        );
        assert_eq!(c.memory, 5, "the special [X Antibody] line paid cost 0");
    }

    // The [Your Turn] WouldDigivolve window: digivolving Ryudamon's top INTO [Ginryumon] pays 3 − 1 = 2.
    #[test]
    fn window_reduces_into_ginryumon_by_one() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // headroom; assert the delta
        g.next_iid = 30;
        // Ryudamon on a black Lv.2 base (field top) so the cost mod is live.
        g.players[0].battle.push(inst(1, &["T-B2", "BT20-010"]));
        g.players[0].hand = vec!["T-GIN".into()];
        g.players[0].deck = vec!["T-B2".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[], // one (discounted) line ⇒ forced, no pause
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "cost 3 − 1 = 2");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-GIN")
        );
    }

    // Q4292: a BREEDING-area Ryudamon would-digivolve into [Ginryumon] does NOT get the reduction —
    // the `WouldDigivolve` window self-gates to the battle area (§3-4-7 + the subject sweep only scans
    // `battle`), so a breeding-area digivolve opens no window and pays the full printed cost.
    #[test]
    fn breeding_area_does_not_reduce() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // Ryudamon in the BREEDING area (not battle). Digivolving it into [Ginryumon] from hand.
        g.players[0].breeding.push(inst(1, &["T-B2", "BT20-010"]));
        g.players[0].hand = vec!["T-GIN".into()];
        g.players[0].deck = vec!["T-B2".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 3,
            "breeding-area digivolve pays the FULL cost 3 (Q4292)"
        );
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-010", "T-GIN"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 2000,
            "+2000 on your turn"
        );
    }
}
