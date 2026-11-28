//! BT8-002 Hiyarimon（ヒヤリモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [All Turns] While your opponent has no Digimon with digivolution cards, this Digimon
//!            gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1693.

use crate::cards::prelude::*;

/// Whether the controller's opponent has ANY field Digimon carrying ≥1 digivolution card.
fn opponent_has_evolved_digimon(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && digivolution_card_count(pctx.game, inst.iid()) >= 1
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-002",
    name: "ヒヤリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| !opponent_has_evolved_digimon(pctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OEGG: CardDef = CardDef {
        number: "T-OEGG",
        name: "Oeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Opponent has only NAKED Digimon (no digivolution cards) ⇒ +1000. [All Turns]: on the
    // opponent's turn too.
    #[test]
    fn plus_1000_when_opponent_has_no_evolved_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [All Turns] still active
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(stack_of(1, &["BT8-002", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // naked
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 1000);
    }

    // Q1693: opponent has NO Digimon at all ⇒ condition met ⇒ +1000.
    #[test]
    fn plus_1000_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-002", "T-TOP"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "met with no opp Digimon (Q1693)"
        );
    }

    // Opponent has a Digimon WITH a digivolution card ⇒ no buff.
    #[test]
    fn no_buff_when_opponent_has_an_evolved_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-002", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-OEGG", "T-OPP"])); // has a digivolution card
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "opp has an evolved Digimon → no buff"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT8-002` record.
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
        g.players[0].battle.push(stack_of(1, &["BT8-002", "T-TOP"]));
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
