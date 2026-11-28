//! EX9-036 Pomumon（ポームモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vegetation/WG, Data.
//! Digivolve: Green cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0.
//! Effect: [Your Turn] When this Digimon would digivolve into a Digimon card with the [WG] trait,
//!         reduce the digivolution cost by 1.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A:
//!   Q4788 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area
//!     (§3-4-7).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX9-036",
    name: "ポームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| crate::card_query::catalog::ex9_036::TRAIT_EXACT_1.matches(&d),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [WG]-trait Lv.4 hand card whose line accepts a Lv.3 Green top (cost 3).
    static WG4: CardDef = CardDef {
        number: "T-WG4",
        name: "Wingmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // A non-[WG] Lv.4 hand card (same Green Lv.3 line, cost 3) — the reducer must NOT fire.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::TEST_PLANT],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: digivolving Pomumon into a [WG] Lv.4 (line cost 3) pays only 2 (−1). Revert-proof:
    // reverting the reducer would leave the full 3 cost, so the memory delta distinguishes them.
    #[test]
    fn digivolve_into_wg_reduces_cost_by_1() {
        let reg = Registry::new(vec![&CARD, &WG4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-036"]));
        g.players[0].hand = vec!["T-WG4".into()];
        g.players[0].deck = vec!["T-WG4".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // The passive reducer applies automatically — no confirmation to answer.
            &[],
        );
        // 5 − 2 (cost 3 reduced by 1) = 3.
        assert_eq!(
            e.committed().memory,
            3,
            "[WG] digivolve cost reduced by 1 (paid 2, not 3)"
        );
    }

    // [Your Turn]: digivolving Pomumon into a NON-[WG] Lv.4 (line cost 3) pays the full 3 (no reduce).
    #[test]
    fn digivolve_into_non_wg_no_reduce() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-036"]));
        g.players[0].hand = vec!["T-P4".into()];
        g.players[0].deck = vec!["T-P4".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // The into-card isn't [WG], so Pomumon's reducer never becomes a live responder.
            &[],
        );
        // 5 − 3 (full cost, no reduce) = 2.
        assert_eq!(
            e.committed().memory,
            2,
            "non-[WG] digivolve pays the full cost"
        );
    }

    // Inherited [All Turns] +1000 DP applies on either turn.
    #[test]
    fn inherited_all_turns_dp_1000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-036", "T-HOST"]));
        g.turn = 0;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000 + 1000);
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000 + 1000);
    }
}
