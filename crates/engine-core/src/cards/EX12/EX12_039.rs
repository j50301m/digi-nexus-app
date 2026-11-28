//! EX12-039 Takinmon（ターキモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[Shambala]/[SW].
//! Digivolve: Yellow Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [SW] trait,
//!     reduce the cost by 1.
//! [Inherited Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! [Security] (none)
//! Q&A:
//!   Q6799 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area
//!     (§3-4-7).
//!     the EX9-036 Q4788 precedent.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX12-039",
    name: "ターキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    // [Inherited] ＜Barrier＞ — a role-scoped grant of the §16-25 keyword (BT13-043 idiom).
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
        applies: |d| crate::card_query::catalog::ex12_039::TRAIT_EXACT_1.matches(&d),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [SW]-trait Lv.4 hand card whose line accepts a Lv.3 Yellow top (cost 3).
    static SW4: CardDef = CardDef {
        number: "T-SW4",
        name: "Swordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // A non-[SW] Lv.4 hand card (same Yellow Lv.3 line) — the reducer must NOT fire.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [Your Turn]: digivolving Takinmon (battle area) into an [SW] Lv.4 (line cost 3) pays 2.
    // Revert-proof: without the reducer the full 3 would be paid.
    #[test]
    fn digivolve_into_sw_reduces_cost_by_1() {
        let reg = Registry::new(vec![&CARD, &SW4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-039"]));
        g.players[0].hand = vec!["T-SW4".into()];
        g.players[0].deck = vec!["T-SW4".into(); 3]; // §8-1-3 digivolve draw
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
            5 - 2,
            "[SW] digivolve cost 3 reduced by 1"
        );
    }

    // A non-[SW] into-card pays the full printed cost (the trait gate).
    #[test]
    fn digivolve_into_non_sw_no_reduce() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-039"]));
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
            &[],
        );
        assert_eq!(
            e.committed().memory,
            5 - 3,
            "non-[SW] digivolve pays the full cost"
        );
    }

    // Q6799: in the BREEDING area the [Your Turn] effect does not trigger — the same [SW]
    // digivolve pays the full printed cost.
    #[test]
    fn q6799_breeding_digivolve_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &SW4]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["EX12-039"]));
        g.players[0].hand = vec!["T-SW4".into()];
        g.players[0].deck = vec!["T-SW4".into(); 3];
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
            c.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-SW4"),
            "the breeding-area digivolve went through"
        );
        assert_eq!(c.memory, 5 - 3, "Q6799: no reduction in the breeding area");
    }

    // Inherited ＜Barrier＞ is granted to the carrier only while Takinmon is BURIED.
    #[test]
    fn inherited_barrier_granted_when_buried() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX12-039", "T-HOST"])); // buried under the host
        g.players[0].battle.push(inst(2, &["EX12-039"])); // as the top card — no inherited
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "buried grant is live"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no self-grant on top"
        );
    }
}
