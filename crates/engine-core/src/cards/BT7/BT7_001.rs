//! BT7-001 Kapurimon（カプリモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While you have a Tamer in play, this Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1502.

use crate::cards::prelude::*;

/// Whether the controller has any battle-area Tamer (any colour) in play.
fn has_any_tamer(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT7-001",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: has_any_tamer,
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1502: a Tamer of ANY colour activates the inherited +1000 DP.
    #[test]
    fn inherited_plus_1000_with_any_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT7-001", "T-TOP"])); // Kapurimon under a top
        g.players[0].battle.push(stack_of(2, &["T-BTMR"])); // a blue Tamer (any colour)
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "+1000 with a Tamer in play"
        );
    }

    #[test]
    fn inherited_no_buff_without_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT7-001", "T-TOP"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000, "no Tamer ⇒ no buff");
    }

    // [Your Turn]: no buff on the opponent's turn even with a Tamer in play.
    #[test]
    fn inherited_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(stack_of(1, &["BT7-001", "T-TOP"]));
        g.players[0].battle.push(stack_of(2, &["T-BTMR"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "[Your Turn] off on opponent turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT7-001` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &BLUE_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT7-001", "T-TOP"]));
        g.players[0].battle.push(stack_of(2, &["T-BTMR"]));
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
