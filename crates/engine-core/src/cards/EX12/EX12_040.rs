//! EX12-040 Salamon（プロットモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine /
//!   [Mammal]/[VB].
//! Digivolve: Yellow Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] [Nyaromon]/Lv.2 w/[VB] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Holy Beast] or
//!     [VB] trait, reduce the cost by 1.
//! [Inherited Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! [Security] (none)
//! Q&A:
//!   Q6800 — the [Your Turn] effect does NOT trigger while this card is in the BREEDING area
//!     (§3-4-7).
//!     the EX9-036 Q4788 / EX12-039 Q6799 precedent.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX12-040",
    name: "プロットモン",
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
        // [Special Digivolution Condition] [Digivolve] [Nyaromon]/Lv.2 w/[VB] trait: Cost 0.
        DigivolveReq {
            name_exact: Some("ニャロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL, crate::TypeTrait::VB],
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
        applies: |d| {
            crate::card_query::catalog::ex12_040::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex12_040::TRAIT_EXACT_2.matches(&d)
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Holy Beast]-trait Lv.4 hand card whose line accepts a Lv.3 Yellow top (cost 3).
    static HB4: CardDef = CardDef {
        number: "T-HB4",
        name: "Holymon",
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
        traits: &[crate::TypeTrait::HOLY_BEAST],
        ..CardDef::EMPTY
    };
    // A non-[Holy Beast]/non-[VB] Lv.4 hand card — the reducer must NOT fire.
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

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-040");
        assert_eq!(CARD.digivolve.len(), 3, "1 standard + 2 SDC lines");
        assert_eq!(CARD.digivolve[1].name_exact, Some("ニャロモン"));
        assert_eq!(CARD.digivolve[2].traits, &["VB"]);
    }

    // [Your Turn]: digivolving Salamon into a [Holy Beast] Lv.4 (line cost 3) pays 2.
    #[test]
    fn digivolve_into_holy_beast_reduces_cost_by_1() {
        let reg = Registry::new(vec![&CARD, &HB4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-040"]));
        g.players[0].hand = vec!["T-HB4".into()];
        g.players[0].deck = vec!["T-HB4".into(); 3]; // §8-1-3 digivolve draw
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
            "[Holy Beast] digivolve cost 3 reduced by 1"
        );
    }

    // A card with neither trait pays the full printed cost (the trait gate). Revert-proof.
    #[test]
    fn digivolve_into_plain_no_reduce() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-040"]));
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
            "neither trait — full cost paid"
        );
    }

    // Inherited ＜Barrier＞ is granted to the carrier only while Salamon is BURIED.
    #[test]
    fn inherited_barrier_granted_when_buried() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX12-040", "T-HOST"])); // buried under the host
        g.players[0].battle.push(inst(2, &["EX12-040"])); // as the top card — no inherited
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
