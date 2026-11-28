//! EX5-003 Nyaromon（ニャロモン） — Digi-Egg / Green / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none — a Digi-Egg has no digivolve line)
//! [Effect] (none)
//! [Inherited] [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX5-003",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.3 that hatched from Nyaromon (its active top, so the buried Nyaromon's inherited
    // suspended-DP box is live).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Nyaromon buried under a Lv.3 host → +1000 DP ONLY while the carrier is suspended.
    #[test]
    fn inherited_plus_1000_dp_only_while_suspended() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX5-003", "T-TOP"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000,
            "unsuspended → no inherited bonus"
        );
        let mut g2 = e.committed().clone();
        g2.players[0].battle[0].suspended = true;
        let e2 = Engine::new(g2, &reg);
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 1),
            4000,
            "suspended → +1000 inherited"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 while
    /// suspended (proven above), so the fold lands a `MOD\tEX5-003` record.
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
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX5-003", "T-TOP"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
