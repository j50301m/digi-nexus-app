//! BT24-033 Salamon（プロットモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Mammal]/[Iliad]/[TS].
//! Digivolve: Yellow/Red Lv.2: Cost 0 (dual-colour source line — §4-24: TWO single-colour lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Iliad] trait,
//!     reduce the digivolution cost by 1.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! Q&A: Q5612 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT24-033",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Yellow/Red Lv.2: Cost 0 — the §4-24 dual-colour requirement = two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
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
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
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
                && crate::card_query::catalog::bt24_033::TRAIT_EXACT_1.matches(&d)
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Iliad] Lv.4 to digivolve INTO (printed line: 2 from a yellow Lv.3).
    static ILIAD: CardDef = CardDef {
        number: "T-ILI",
        name: "Iliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    // A traitless Lv.4 (same line) — the reducer must not apply.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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

    // Battle-area Salamon digivolving into an [Iliad] Digimon → the printed cost 2 is paid as 1.
    #[test]
    fn reduces_cost_into_iliad_on_battle_area() {
        let reg = Registry::new(vec![&CARD, &ILIAD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-033"]));
        g.players[0].hand = vec!["T-ILI".into()];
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

    // A non-[Iliad] target pays the full cost.
    #[test]
    fn no_reduction_for_other_targets() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-033"]));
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

    // Q5612: a BREEDING-area Salamon digivolving into an [Iliad] Digimon pays the FULL cost.
    #[test]
    fn q5612_no_reduction_from_breeding_area() {
        let reg = Registry::new(vec![&CARD, &ILIAD, &FILL, &EGG]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-EGG", "BT24-033"]));
        g.players[0].hand = vec!["T-ILI".into()];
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
            "Q5612: full cost 2 paid from breeding (10 → 8)"
        );
    }

    // Inherited ＜Barrier＞ while buried; the dual-colour dreq is OR-split (§4-24).
    #[test]
    fn inherited_barrier_and_or_split_lines() {
        let reg = Registry::new(vec![&CARD, &ILIAD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-033", "T-ILI"])); // Salamon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited ＜Barrier＞ when buried"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour requirement must be two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );
    }
}
