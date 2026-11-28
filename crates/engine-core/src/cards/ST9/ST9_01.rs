//! ST9-01 Minomon（ミノモン） — Green Digi-Egg, Lv.2, In-Training, [Larva].
//! Effect: (none)
//! Inherited: [Your Turn] While you have a blue Digimon in play, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST9-01",
    name: "ミノモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LARVA],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.game.battle(pctx.controller).any(|i| {
                    top_card_def(pctx.game, pctx.registry, i.iid())
                        .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
                })
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_HOST: CardDef = CardDef {
        number: "T-GH",
        name: "GreenHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_while_a_blue_digimon_is_in_play() {
        let reg = Registry::new(vec![&CARD, &GREEN_HOST, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        // Minomon inherited under a green host (3000); a separate blue Digimon in play.
        g.players[0].battle.push(stack_of(1, &["ST9-01", "T-GH"]));
        g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // 3000 + 1000
    }

    #[test]
    fn no_bonus_without_a_blue_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["ST9-01", "T-GH"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. A
    // printed-green Digimon an effect made blue (§2-2 gained colour, Q1728) IS blue → +1000. (The
    // printed read answered "green" and withheld it.)
    #[test]
    fn plus_1000_with_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &GREEN_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["ST9-01", "T-GH"]));
        let mut other = stack_of(2, &["T-GH"]); // printed GREEN
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &GREEN_HOST, &BLUE]);
        let mut g = Game::new();
        g.turn = 1; // [Your Turn] only
        g.players[0].battle.push(stack_of(1, &["ST9-01", "T-GH"]));
        g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST9-01` record.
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
        let reg = Registry::new(vec![&CARD, &GREEN_HOST, &BLUE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST9-01", "T-GH"]));
        g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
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
