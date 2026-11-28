//! BT25-010 Hawkmon（ホークモン） — Digimon / Red·Green / Lv.3 / DP 2000 / play 3 / Rookie / Free /
//!   [Avian]/[Iliad]/[TS].
//! Digivolve: Red Lv.2: Cost 1 / Yellow Lv.2: Cost 1 (§4-24 dual dump row `colors:["red","yellow"]`
//!   = TWO single-colour OR lines, never an AND — the card itself is Red/Green; the printed base
//!   lines are red/yellow).
//!   [Special Digivolution Condition] [Digivolve] [Poromon]/Lv.2 w/[TS] trait: Cost 0
//!   (= TWO lines: the bare-name `[Poromon]` §2-3-1-2 exact line + the Lv.2 w/[TS] line, both 0).
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with [Avian], [Bird],
//!     [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits, reduce the
//!     cost by 1.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q6254 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area
//!   (the BT24-019 Q5601 family).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT25-010",
    name: "ホークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Yellow]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Poromon]/Lv.2 w/[TS] trait: Cost 0 (two lines).
        DigivolveReq {
            name_exact: Some("ポロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AVIAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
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
        // 「特徴に「鳥」/「獣」を含むデジモンカード」
        applies: |d| {
            d.printed_card_type() == CardType::Digimon
                && (crate::card_query::catalog::bt25_010::TRAIT_CONTAINS_1.matches(&d)
                    || crate::card_query::catalog::bt25_010::TRAIT_CONTAINS_2.matches(&d))
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Bird] Lv.4 to digivolve INTO (printed line: 2 from a red Lv.3).
    static BIRD4: CardDef = CardDef {
        number: "T-BIRD4",
        name: "Birdfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-only Lv.4 with the same line — the reducer must NOT apply (exact equality).
    static SEA4: CardDef = CardDef {
        number: "T-SEA4",
        name: "Seafourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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

    // [Your Turn]: digivolving into a [Bird] Digimon pays the printed 2 as 1.
    #[test]
    fn reduces_cost_into_family_target() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-010"]));
        g.players[0].hand = vec!["T-BIRD4".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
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
        assert_eq!(e.committed().memory, 9, "cost 2 − 1 = 1 paid (10 → 9)");
    }

    // A [Sea Animal]-only target pays the full cost ("other than [Sea Animal]").
    #[test]
    fn no_reduction_for_sea_animal_target() {
        let reg = Registry::new(vec![&CARD, &SEA4, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-010"]));
        g.players[0].hand = vec!["T-SEA4".into()];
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
        assert_eq!(e.committed().memory, 8, "full cost 2 paid (10 → 8)");
    }

    // Another Digimon of yours digivolving does NOT get Hawkmon's self-keyed reduction.
    #[test]
    fn no_reduction_for_another_digimon() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-010"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // a plain red Lv.3
        g.players[0].hand = vec!["T-BIRD4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            8,
            "full cost 2 — 'this Digimon' is self-keyed"
        );
    }

    // Q6254: a BREEDING-area Hawkmon digivolving into a family target pays the FULL cost.
    #[test]
    fn q6254_no_reduction_from_breeding_area() {
        static EGG: CardDef = CardDef {
            number: "T-EGG",
            name: "Eggmon",
            card_type: CardType::DigiEgg,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILL, &EGG]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-EGG", "BT25-010"]));
        g.players[0].hand = vec!["T-BIRD4".into()];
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
            8,
            "Q6254: full cost 2 paid from breeding (10 → 8)"
        );
    }

    // Static shape: red+yellow OR lines, the [Poromon] exact-name + [TS] special lines, and the
    // inherited [Your Turn] DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ポロモン") && r.cost == 0),
            "[Poromon] is a §2-3-1-2 bare-name EXACT line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );

        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-010", "T-FILL"])); // Hawkmon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no boost on the opponent's turn"
        );
    }
}
