//! BT20-046 Espimon（エスピモン） — Digimon / Black·Blue (DUAL) / Lv.3 / DP 1000 / play cost 3 / Rookie /
//!   Virus / [Cyborg]/[LIBERATOR].
//! Digivolve: Black·Blue Lv.2: Cost 1.
//! [Special Digivolution Condition] [Digivolve] [Kapurimon]: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Cyborg] or [Machine]
//!     trait, reduce the digivolution cost by 1.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q4369, Q2965.

use crate::cards::prelude::*;

/// "a Digimon card with the [Cyborg] or [Machine] trait" — the §16-10 reduce target (rule-trait aware).
fn cyborg_or_machine_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt20_046::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_046::TRAIT_EXACT_2.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-046",
    name: "エスピモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kapurimon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("カプリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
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
        applies: cyborg_or_machine_digimon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Cyborg] Digimon digivolving from a Lv.3 for a printed cost of 3 — the reduce target.
    static CYBORG4: CardDef = CardDef {
        number: "T-CY4",
        name: "Cyborg4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 NON-[Cyborg]/[Machine] Digimon (control: no reduction).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DUAL colours + the [Kapurimon] cost-0 special line.
    #[test]
    fn dual_colours_and_kapurimon_line() {
        assert_eq!(CARD.colors, [Color::Black, Color::Blue]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("カプリモン") && r.cost == 0)
        );
    }

    // [Your Turn]: digivolving into a [Cyborg] Lv.4 reduces the cost by 1 (3 → 2).
    #[test]
    fn reduces_cost_into_cyborg() {
        let reg = Registry::new(vec![&CARD, &CYBORG4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST", "BT20-046"])); // Espimon top (Lv.3) over a Lv.3
        g.players[0].hand = vec!["T-CY4".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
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
        assert_eq!(e.committed().memory, -2, "cost 3 reduced by 1 → paid 2");
    }

    // No reduction digivolving into a plain (non-Cyborg/Machine) card (full cost 3 → −3).
    #[test]
    fn no_reduction_into_plain_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST", "BT20-046"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-FOE".into()];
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
            -3,
            "no reduction into a plain card (full cost 3)"
        );
    }

    // Inherited [All Turns] +1000 DP: Espimon buried under a host raises the carrier's DP.
    #[test]
    fn inherited_dp_1000_when_buried() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-046", "T-HOST"])); // Espimon buried under 3000 host
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "3000 + inherited 1000"
        );
    }
    // "When THIS Digimon would digivolve": a bystander BT20-046 must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [Cyborg] card (cross-instance responder pool;
    // the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_gives_no_discount_to_another_digimon() {
        let reg = Registry::new(vec![&CARD, &CYBORG4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT20-046"])); // bystander BT20-046
        g.players[0].hand = vec!["T-CY4".into()];
        g.players[0].deck = vec!["T-CY4".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "full cost 3 paid — no bystander discount"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("カプリモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }
}
