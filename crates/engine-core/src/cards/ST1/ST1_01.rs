//! ST1-01 Koromon（コロモン） — Red Digi-Egg, Lv.2, no DP, no cost, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has 4 or more digivolution cards, it
//!            gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-01",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        // [Your Turn] While this Digimon has >= 4 digivolution cards, +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_instance()
                    .map_or(0, |instance| instance.digivolution_len())
                    >= 4
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 red top to sit above Koromon, so the stack can carry 4 digivolution
    // cards (the egg + 3 fillers) and read as a battle Digimon.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.4 attacker with DP 3500 to test the battle threshold.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3500),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // A neutral red filler digivolution card (no persistent of its own), so a stack
    // can reach 4 digivolution cards with EXACTLY one Koromon — isolating the per-copy
    // +1000 (each Koromon's inherited effect stacks independently per §4-3-3, so using
    // multiple Koromon would multiply the bonus and not prove "+1000 per copy").
    static FILL: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn four_digivolution_cards_grants_exactly_plus_1000_on_your_turn() {
        // Stack of 5: top Topmon (DP 3000) + 4 digivolution cards = ONE Koromon + 3
        // fillers ⇒ the >=4 threshold fires for the single Koromon ⇒ EXACTLY +1000 ⇒
        // effective 4000 > 3500 attacker ⇒ wins (proves the per-copy amount is +1000,
        // not just that the threshold fires).
        let reg = Registry::new(vec![&CARD, &TOP, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST1-01", "T-FIL", "T-FIL", "T-FIL", "T-TOP"]));
        g.players[1].battle.push(stack_of(2, &["T-ATK"]));
        g.players[1].battle[0].suspended = true; // legal attack target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // 3500 deleted
        assert_eq!(e.committed().players[0].battle.len(), 1); // 4000 survives
    }

    #[test]
    fn three_digivolution_cards_no_boost_loses() {
        // Only 3 digivolution cards (Koromon + 2 fillers, < 4) ⇒ no boost ⇒ 3000 <
        // 3500 ⇒ loses.
        let reg = Registry::new(vec![&CARD, &TOP, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST1-01", "T-FIL", "T-FIL", "T-TOP"]));
        g.players[1].battle.push(stack_of(2, &["T-ATK"]));
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 deleted (lost)
    }
}
