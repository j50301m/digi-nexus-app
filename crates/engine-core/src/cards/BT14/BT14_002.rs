//! BT14-002 Bukamon（プカモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has no Digimon with as many or more digivolution cards
//!            as this Digimon, this Digimon gains ＜Jamming＞.
//! Security: (none)
//! Q&A: Q6004 — a "while your opponent has no Digimon with X" condition is ALSO met when the
//!      opponent has no Digimon at all.

use crate::cards::prelude::*;

/// Whether the controller's opponent has ANY field Digimon whose digivolution-card count is `>=`
/// the carrier's own (`self_iid`) digivolution-card count.
fn opponent_has_equal_or_more_dvc(pctx: &PersistentCtx) -> bool {
    let mine = pctx
        .this_instance()
        .map_or(0, |instance| instance.digivolution_len());
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && digivolution_card_count(pctx.game, inst.iid()) >= mine
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT14-002",
    name: "プカモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| !opponent_has_equal_or_more_dvc(pctx),
            grants: &[Modifier::Keyword(Property::Jamming)],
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    // Carrier has 1 dvc (Bukamon under TOP). Opponent's only Digimon is naked (0 dvc < 1) ⇒ Jamming.
    #[test]
    fn jamming_when_opponent_has_fewer_dvc() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-002", "T-TOP"])); // 1 dvc
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // 0 dvc
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "opp has fewer dvc → Jamming"
        );
    }

    // Q6004: opponent has NO Digimon ⇒ condition met ⇒ Jamming.
    #[test]
    fn jamming_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-002", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "met with no opp Digimon (Q6004)"
        );
    }

    // Opponent has a Digimon with EQUAL dvc (1) ⇒ no Jamming ("as many or more").
    #[test]
    fn no_jamming_when_opponent_has_equal_dvc() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-002", "T-TOP"])); // 1 dvc
        g.players[1].battle.push(stack_of(10, &["T-OEGG", "T-OPP"])); // 1 dvc (equal)
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "equal dvc → no Jamming"
        );
    }

    // [Your Turn] only: on the opponent's turn the window is closed even when met.
    #[test]
    fn no_jamming_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-002", "T-TOP"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "[Your Turn] closed on opp turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Jamming＞ (proven
    /// above), so the fold lands a `MOD\tBT14-002` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-002", "T-TOP"])); // 1 dvc
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // 0 dvc
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
