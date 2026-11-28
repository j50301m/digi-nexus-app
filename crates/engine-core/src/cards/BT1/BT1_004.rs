//! BT1-004 Wanyamon（ワニャモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has 2 or more Digimon with no digivolution
//!            cards in play, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-004",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                    .len()
                    >= 2
            },
            grants: &[Modifier::Dp(2000)],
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
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_2000_with_two_bare_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(stack_of(1, &["BT1-004", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].battle.push(stack_of(11, &["T-FOE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // 4000 + 2000
    }

    #[test]
    fn no_bonus_with_only_one_bare_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT1-004", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT1-004` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-004", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].battle.push(stack_of(11, &["T-FOE"]));
        g.players[0].battle.push(stack_of(2, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
