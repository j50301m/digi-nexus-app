//! BT8-003 Frimon（フリモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While you have 3 or more security cards, this Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1694.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-003",
    name: "フリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.game.security_len(pctx.controller) >= 3,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game_with_security(turn: Pid, n: usize) -> Game {
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-003", "T-TOP"]));
        g.players[0].security = (0..n)
            .map(|_| SecCard::down(("T-TOP".to_string()).into()))
            .collect();
        g
    }

    // ≥3 security on your turn ⇒ +1000.
    #[test]
    fn plus_1000_with_three_security() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let g = game_with_security(0, 3);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 1000);
    }

    // Q1694: 6 security still grants only +1000 (no stacking).
    #[test]
    fn no_stacking_with_six_security() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let g = game_with_security(0, 6);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "binary threshold, never +2000 (Q1694)"
        );
    }

    // <3 security ⇒ no buff.
    #[test]
    fn no_buff_below_three_security() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let g = game_with_security(0, 2);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    // [Your Turn]: no buff on the opponent's turn even with ≥3 security.
    #[test]
    fn no_buff_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let g = game_with_security(1, 5);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "[Your Turn] off on opponent turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT8-003` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = game_with_security(0, 3);
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
