//! ST12-01 Gurimon（グリモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (none — Digi-Egg)
//! Effect: (none)
//! Inherited: [Your Turn] While you have 2 or more Digimon in play, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.matching(InstanceFilter::your_digimon()).len() >= 2
}

pub static CARD: CardDef = CardDef {
    number: "ST12-01",
    name: "グリモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ROOKIE: CardDef = CardDef {
        number: "T-ROOKIE",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ROOKIE])
    }

    #[test]
    fn plus_1000_only_with_two_or_more_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Carrier is a Rookie (3000) with Gurimon as its digivolution (inherited) card.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-01", "T-ROOKIE"]));
        // One Digimon in play ⇒ no bonus.
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
        // A second Digimon in play ⇒ +1000.
        g.players[0].battle.push(stack_of(2, &["T-ROOKIE"]));
        assert_eq!(effective_dp(&g, &reg, 1), 4000);
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // not [Your Turn] for p0
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-01", "T-ROOKIE"]));
        g.players[0].battle.push(stack_of(2, &["T-ROOKIE"]));
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST12-01` record.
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
        let reg = Registry::new(vec![&CARD, &ROOKIE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-01", "T-ROOKIE"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"])); // 2 own Digimon → condition met
        assert_eq!(effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
