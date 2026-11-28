//! BT20-038 Falcomon（ファルコモン） — Digimon / Green·Yellow (DUAL) / Lv.3 / DP 1000 / play cost 3 / Rookie /
//!   Vaccine / [Avian]·[ACCEL].
//! Digivolve: Green·Yellow Lv.2: Cost 1.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Pinamon] or Lv.2 w/[ACCEL] trait: Cost 0
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [ACCEL] trait, reduce
//!     the digivolution cost by 1.
//! [Inherited]
//!   ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks
//!     security before the attack ends.)
//! [Security] (none)
//!
//! Q&A references: Q4355.

use crate::cards::prelude::*;

/// The digivolve-INTO card carries the [ACCEL] trait — the window predicate.
fn into_accel(def: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt20_038::TRAIT_EXACT_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-038",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Green, Yellow]).
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] [Digivolve] [Pinamon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ピナモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[ACCEL] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::ACCEL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_accel,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.2 source — pays the regular green Lv.2 cost-1 line.
    static GREEN2: CardDef = CardDef {
        number: "T-G2",
        name: "Green2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An [ACCEL] Champion hand target (printed: green Lv.3, cost 4) — trait-match cost cut.
    static ACCEL_EVO: CardDef = CardDef {
        number: "T-AEVO",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // A non-[ACCEL] Champion hand target (printed: green Lv.3, cost 4) — NO cost cut.
    static PLAIN_EVO: CardDef = CardDef {
        number: "T-PEVO",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The special lines + DUAL OR-lines are present.
    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ピナモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 1)
        );
        // DUAL = two single-colour lines (never a &[Green, Yellow] AND line).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [Your Turn] WouldDigivolve window: digivolving Falcomon's top INTO an [ACCEL] card pays 4 − 1 = 3.
    #[test]
    fn would_digivolve_into_accel_reduced_by_one() {
        let reg = Registry::new(vec![&CARD, &GREEN2, &ACCEL_EVO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // iid 1: Falcomon over a green Lv.2 (a battle-area top with the WouldDigivolve window live).
        g.players[0].battle.push(inst(1, &["T-G2", "BT20-038"]));
        g.players[0].hand = vec!["T-AEVO".into()];
        g.players[0].deck = vec!["T-G2".into(); 3]; // §8-1-3 digivolve draw
        let before = crate::memory_from(&g, 0);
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
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-AEVO"),
            "digivolved into the [ACCEL] card"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3,
            "cost 4 reduced by 1 → 3 paid"
        );
    }

    // A non-[ACCEL] digivolve target is NOT discounted (pays the full 4).
    #[test]
    fn non_accel_into_is_not_reduced() {
        let reg = Registry::new(vec![&CARD, &GREEN2, &PLAIN_EVO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G2", "BT20-038"]));
        g.players[0].hand = vec!["T-PEVO".into()];
        g.players[0].deck = vec!["T-G2".into(); 3];
        let before = crate::memory_from(&g, 0);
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
            crate::memory_from(c, 0),
            before - 4,
            "non-[ACCEL] target pays the full cost 4"
        );
    }

    // Inherited ＜Piercing＞: while Falcomon is a digivolution card the carrier has ＜Piercing＞.
    #[test]
    fn inherited_piercing() {
        let reg = Registry::new(vec![&CARD, &ACCEL_EVO]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-038", "T-AEVO"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "inherited ＜Piercing＞"
        );
    }
}
