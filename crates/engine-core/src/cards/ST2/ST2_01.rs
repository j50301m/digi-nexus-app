//! ST2-01 Tsunomon（ツノモン） — Blue Digi-Egg, Lv.2, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] This Digimon gets +1000 DP when battling an opponent's
//!            Digimon that has no digivolution cards.
//! Security: (none)
//!
//! A battle-only conditional DP (`CardDef::battle_mods`): while Tsunomon sits as a
//! digivolution card (`ActiveAt::Inherited`) on its controller's turn, the Digimon it is
//! under gets +1000 DP in any §14 battle whose opponent has no digivolution cards
//! (`BattleCtx::opponent_digivolution_cards() == 0`). It is NOT folded into the general
//! effective DP, so it only swings the actual battle, never filters / §17.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-01",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    battle_mods: &[BattleMod {
        // [Your Turn] +1000 DP when battling an opponent's Digimon with no digivolution cards.
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        apply: |ctx| {
            if ctx.opponent_digivolution_cards() == 0 {
                1000
            } else {
                0
            }
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 top above the inherited Tsunomon (printed DP 3000).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 3500-DP defender — straddles the +1000 swing (3000 loses, 4000 wins).
    static DEF: CardDef = CardDef {
        number: "T-DEF",
        name: "Defmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3500),
        play_cost: CardNumber::new(4),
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

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn plus_1000_vs_naked_opponent_wins_the_battle() {
        // [Tsunomon-inherited, Top(3000)] attacks a naked 3500 defender. The +1000 (vs a
        // no-digivolution opponent) makes it 4000 > 3500 ⇒ the defender is deleted and the
        // attacker survives. Without the bonus it would be 3000 < 3500 and the attacker dies.
        let reg = Registry::new(vec![&CARD, &TOP, &DEF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-01", "T-TOP"], false));
        g.players[1].battle.push(stack_of(2, &["T-DEF"], true)); // naked, suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // 3500 deleted
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1)); // 4000 survives
    }

    // §4-3-2: a FACE-DOWN digivolution card is still a digivolution card — §4-7-9/10 only take
    // its card information away, not its slot. So an opponent carrying nothing but a face-down
    // one is not "a Digimon with no digivolution cards" and hands out no +1000.
    #[test]
    fn a_face_down_digivolution_card_denies_the_bonus() {
        let reg = Registry::new(vec![&CARD, &TOP, &DEF, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-01", "T-TOP"], false));
        g.players[1].battle.push(
            stack_of(2, &["T-DEF"], true).with_facedown_digivolution(vec!["T-EGG".to_string()]),
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        // No bonus ⇒ 3000 attacker < 3500 defender ⇒ the attacker dies and the defender lives.
        assert_eq!(e.committed().players[0].battle.len(), 0);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 2));
    }

    #[test]
    fn no_bonus_when_opponent_has_digivolution_cards() {
        // Same battle, but the defender has a digivolution card (Egg under Def) ⇒ the
        // condition fails, no +1000, so the 3000 attacker loses to the 3500 defender.
        let reg = Registry::new(vec![&CARD, &TOP, &DEF, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-01", "T-TOP"], false));
        g.players[1]
            .battle
            .push(stack_of(2, &["T-EGG", "T-DEF"], true)); // has a digivolution card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted (no bonus)
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 2)); // 3500 survives
    }
}
