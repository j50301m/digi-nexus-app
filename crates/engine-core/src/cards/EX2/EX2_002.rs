//! EX2-002 Xiaomon（シャオモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [All Turns] While this Digimon is level 4, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn while_level_4_dp_1000_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .map_or(CardNumber::ABSENT, |card| card.effective_level())
        == 4
}

pub static CARD: CardDef = CardDef {
    number: "EX2-002",
    name: "シャオモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_level_4_dp_1000_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier sitting over Xiaomon → top level 4 → the +1000 applies.
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Top4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 carrier → top level 5 → no bonus.
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn level_4_carrier_gets_plus_1000() {
        let reg = Registry::new(vec![&CARD, &TOP4, &TOP5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [All Turns] still applies
        g.phase = Phase::Main;
        g.players[0]
            .battle
            .push(stack_of(1, &["EX2-002", "T-TOP4"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "level 4 carrier gets +1000 on either player's turn"
        );
    }

    #[test]
    fn non_level_4_carrier_gets_nothing() {
        let reg = Registry::new(vec![&CARD, &TOP4, &TOP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0]
            .battle
            .push(stack_of(1, &["EX2-002", "T-TOP5"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "level 5 carrier — no bonus"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX2-002` record.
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
        let reg = Registry::new(vec![&CARD, &TOP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["EX2-002", "T-TOP4"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
