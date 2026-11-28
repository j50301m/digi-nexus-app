//! EX1-061 Myotismon（ヴァンデモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 8 / Ultimate / Virus /
//!   [Undead].
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [Your Turn] When this Digimon digivolves into a Digimon card with [Myotismon] in its name
//!         in your hand, reduce the memory cost of the digivolution by 1.
//! Inherited: [Your Turn] While this Digimon has [Myotismon] in its name, all of your Digimon with
//!         ＜Retaliation＞ can attack your opponent's unsuspended level 4 or lower Digimon.
//! Security: (none)
//! Q&A:
//!   Q3246: the `[Your Turn]` cost cut does NOT apply for a Digimon in the BREEDING area (breeding
//!          cards can't activate effects). See the note below.

use crate::card_query::catalog::ex1_061 as query;
use crate::cards::prelude::*;

/// The TARGET hand card has [Myotismon] in its name (the cost-cut predicate).
fn into_myotismon(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "EX1-061",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(|d| d.is_digimon() && d.has_keyword(Property::Retaliation)),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|card| query::PRINTED_1.matches(&card))
            },
            grants: &[Modifier::AttackUnsuspended(
                AttackUnsuspendedScope::LevelAtMost(4),
            )],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: Some(DigivolveOrigin::Hand),
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_myotismon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Purple base to put Myotismon on top of.
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Myotismon]-named Lv.6 hand target: printed digivolve 4 from a Purple Lv.5.
    static VENOM: CardDef = CardDef {
        number: "T-VENOM",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-[Myotismon] Lv.6 hand target (no discount).
    static OTHER6: CardDef = CardDef {
        number: "T-O6",
        name: "Other6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: Myotismon digivolving INTO a [Myotismon]-name card pays 1 less (4 → 3).
    #[test]
    fn digivolve_into_myotismon_name_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &BASE4, &VENOM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // headroom so the digivolve doesn't end the turn (assert the delta)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4", "EX1-061"])); // Myotismon on top
        g.players[0].hand = vec!["T-VENOM".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle // one qualifying (discounted) line ⇒ forced
        );
        let c = e.committed();
        assert_eq!(c.memory, 7, "cost 4 − 1 = 3 paid (10 → 7)");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-VENOM")
        );
    }

    // A non-[Myotismon] target gets no discount (full cost 4, 10 → 6).
    #[test]
    fn digivolve_into_non_myotismon_pays_full() {
        let reg = Registry::new(vec![&CARD, &BASE4, &OTHER6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4", "EX1-061"]));
        g.players[0].hand = vec!["T-O6".into()];
        g.players[0].deck = vec!["T-B4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 6, "full cost 4, no discount (10 → 6)");
    }
}
