//! ST4-01 Motimon（モチモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (none — Digi-Egg)
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon is level 6 or higher, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST4-01",
    name: "モチモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        // [Your Turn] While this Digimon is level 6 or higher, +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .map_or(CardNumber::ABSENT, |card| card.effective_level())
                    .matches(|l| l >= 6)
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 green top to sit over Motimon (triggers the +1000).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A Lv.5 green top (does NOT meet the level-6 threshold).
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn effective_dp_of(top: &'static CardDef, top_num: &str) -> i32 {
        let reg = Registry::new(vec![&CARD, top]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST4-01", top_num])); // Motimon under the top
        let e = Engine::new(g, &reg);
        crate::effective_dp(e.committed(), &reg, 1)
    }

    #[test]
    fn level_six_top_gets_plus_1000() {
        // 11000 printed + 1000 (inherited, level 6) = 12000.
        assert_eq!(effective_dp_of(&TOP6, "T-TOP6"), 12000);
    }

    #[test]
    fn level_five_top_gets_nothing() {
        // 7000 printed, level 5 < 6 ⇒ no bonus.
        assert_eq!(effective_dp_of(&TOP5, "T-TOP5"), 7000);
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        // [Your Turn] gate: a level-6 carrier on the OPPONENT's turn gets no bonus.
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST4-01", "T-TOP6"]));
        let e = Engine::new(g, &reg);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 11000); // no +1000
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST4-01` record.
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
        let reg = Registry::new(vec![&CARD, &TOP6, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST4-01", "T-TOP6"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
