//! BT21-032 Veemon（ブイモン） — Digimon / Blue·Red / Lv.3 / DP 1000 / play 3 / Rookie / Free / [Mini Dragon]·[Hero].
//! Digivolve: Blue·Red Lv.2: Cost 1 (printed dual-colour → TWO single-colour OR lines, §4-24).
//! Effect: [Special Digivolution Condition] [Digivolve] [DemiVeemon]/Lv.2 w/[Hero] trait: Cost 0
//!         [Your Turn] When this Digimon would digivolve into a Digimon card with the [Armor Form] or
//!           [Hero] trait, reduce the digivolution cost by 1.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q4544 — the [Your Turn] effect does NOT trigger from the breeding area (battle-area only).

use crate::cards::prelude::*;

/// "a Digimon card with the [Armor Form] or [Hero] trait" — the digivolve-INTO target predicate.
fn into_armor_or_hero(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_032::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_032::TRAIT_EXACT_2.matches(&d))
}
pub static CARD: CardDef = CardDef {
    number: "BT21-032",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Blue·Red Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [DemiVeemon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("チビモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Hero] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::HERO],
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
        applies: into_armor_or_hero,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Hero] Digimon card (a digivolve-INTO target; also the Lv.2-[Hero] special-line donor when at Lv.2).
    static HERO4: CardDef = CardDef {
        number: "T-HERO4",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_split_and_attribute_free() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND dual-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("チビモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ヒーロー"] && r.cost == 0)
        );
        assert_eq!(
            CARD.attribute.as_trait(),
            ["フリー"],
            "§2-3-2: the [Free] attribute cell IS a trait"
        );
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"フリー")
        );
    }

    // [Your Turn] window: digivolving Veemon INTO a [Hero] card reduces the cost by 1 (3 − 1 = 2).
    #[test]
    fn window_reduces_hero_digivolve_by_one() {
        let reg = Registry::new(vec![&CARD, &HERO4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-032"]));
        g.players[0].hand = vec!["T-HERO4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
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
        assert_eq!(c.memory, 10 - 2, "cost 3 reduced by 1 = 2");
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT21-032", "T-HERO4"]);
    }

    #[test]
    fn window_does_not_fire_for_plain_target() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-032"]));
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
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
        assert_eq!(e.committed().memory, 10 - 3, "plain target → full cost 3");
    }

    // Inherited [Your Turn] +2000 DP while a digivolution card under a carrier; gone on the opponent's turn.
    #[test]
    fn inherited_your_turn_plus_2000() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-032", "T-CAR"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "inherited +2000 on your turn"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no buff on the opponent's turn"
        );
    }
    // "When THIS Digimon would digivolve": a bystander BT21-032 must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [Hero] card (cross-instance responder pool;
    // the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_gives_no_discount_to_another_digimon() {
        static B3: CardDef = CardDef {
            number: "T-B3",
            name: "Blue3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HERO4, &B3, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT21-032"])); // bystander BT21-032
        g.players[0].hand = vec!["T-HERO4".into()];
        g.players[0].deck = vec!["T-HERO4".into(); 3];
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
            10 - 3,
            "full cost 3 paid — no bystander discount"
        );
    }
}
