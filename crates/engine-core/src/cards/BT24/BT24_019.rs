//! BT24-019 Kamemon（カメモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Cyborg]/[Iliad]/[TS].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a blue Digimon card with the [TS] trait,
//!     reduce the digivolution cost by 1.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//! Q&A: Q5601 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT24-019",
    name: "カメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["水棲型"],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Blue)
                && crate::card_query::catalog::bt24_019::TRAIT_EXACT_1.matches(&d)
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue [TS] Lv.4 to digivolve INTO (printed line: 2 from a blue Lv.3).
    static TSMON: CardDef = CardDef {
        number: "T-TS4",
        name: "Tsfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A blue Lv.4 WITHOUT the [TS] trait (same line) — the reducer must not apply.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    // Battle-area Kamemon digivolves into a blue [TS] Digimon → the printed cost 2 is paid as 1.
    #[test]
    fn reduces_cost_into_blue_ts_on_battle_area() {
        let reg = Registry::new(vec![&CARD, &TSMON, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-019"]));
        g.players[0].hand = vec!["T-TS4".into()];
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

    // A non-[TS] blue target pays the full cost.
    #[test]
    fn no_reduction_for_non_ts_targets() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-019"]));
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
        assert_eq!(e.committed().memory, 8, "full cost 2 paid (10 → 8)");
    }

    // Q5601: a BREEDING-area Kamemon digivolving into a blue [TS] Digimon pays the FULL cost.
    #[test]
    fn q5601_no_reduction_from_breeding_area() {
        let reg = Registry::new(vec![&CARD, &TSMON, &FILL, &EGG]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-EGG", "BT24-019"]));
        g.players[0].hand = vec!["T-TS4".into()];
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
            "Q5601: full cost 2 paid from breeding (10 → 8)"
        );
    }

    // Inherited ＜Jamming＞ while buried; the special [TS] digivolve line + (Rule) Aquatic shape.
    #[test]
    fn inherited_jamming_and_static_shape() {
        let reg = Registry::new(vec![&CARD, &TSMON]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-019", "T-TS4"])); // Kamemon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞ when buried"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );
        assert!(
            CARD.rule_traits.contains(&"水棲型"),
            "(Rule) Trait: Has [Aquatic] Type"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "水棲型"),
            "the rule trait feeds base_traits"
        );
    }
}
