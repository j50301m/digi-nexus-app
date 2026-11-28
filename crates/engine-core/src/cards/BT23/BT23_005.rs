//! BT23-005 Elizamon（エリザモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Reptile] or
//!     [Dragonkin] trait, reduce the digivolution cost by 1.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q5215 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area.
//!
//! Q&A references: Q5586.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT23-005",
    name: "エリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| {
            d.printed_card_type() == CardType::Digimon
                && (crate::card_query::catalog::bt23_005::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt23_005::TRAIT_EXACT_2.matches(&d))
        },
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Reptile] Lv.4 to digivolve INTO (printed line: 3 from a red Lv.3).
    static REPT: CardDef = CardDef {
        number: "T-REPT",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    // A traitless Lv.4 (same line) — the reducer must not apply.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // Battle-area Elizamon digivolves into a [Reptile] → the printed cost 3 is paid as 2, and the
    // player was TOLD 2 before committing. The quote is what bought this card: while the
    // reduction was an imperative window, `action_costs` (what `GET /v1/matches/{id}` serves the
    // drag preview) still showed the undiscounted 3 and the discount only appeared on execution —
    // this card and ST10-04 print near-identical text and quoted different numbers.
    #[test]
    fn reduces_cost_into_reptile_on_battle_area() {
        let reg = Registry::new(vec![&CARD, &REPT, &FILL, &EGG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-005"]));
        g.players[0].hand = vec!["T-REPT".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert_eq!(
            crate::action_costs(&g, &reg, std::slice::from_ref(&action))
                .expect("board query settles")
                .first()
                .copied()
                .flatten(),
            Some(ActionCost::exact(2)),
            "the drag preview quotes the DISCOUNTED 2, not the printed 3"
        );
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &[]);
        assert_eq!(e.committed().memory, 8, "cost 3 − 1 = 2 paid (10 → 8)");
    }

    // A non-[Reptile]/[Dragonkin] target pays the full cost.
    #[test]
    fn no_reduction_for_other_targets() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-005"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-FILL".into()];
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
        assert_eq!(e.committed().memory, 7, "full cost 3 paid (10 → 7)");
    }

    // Q5215: a BREEDING-area Elizamon digivolving into a [Reptile] pays the FULL cost — the
    // reducer never triggers from breeding.
    #[test]
    fn q5215_no_reduction_from_breeding_area() {
        let reg = Registry::new(vec![&CARD, &REPT, &FILL, &EGG]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-EGG", "BT23-005"]));
        g.players[0].hand = vec!["T-REPT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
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
        assert_eq!(
            e.committed().memory,
            7,
            "Q5215: full cost 3 paid from breeding (10 → 7)"
        );
    }

    // Inherited [Your Turn] +2000 DP — on the controller's turn only.
    #[test]
    fn inherited_dp_boost_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &REPT]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-005", "T-REPT"])); // Elizamon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no boost on the opponent's turn"
        );
    }
}
