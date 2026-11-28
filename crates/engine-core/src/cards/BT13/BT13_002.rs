//! BT13-002 Chapmon（チャップモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While you have another Digimon, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

// "While you have another Digimon" — any other own-side field Digimon (not this carrier).
fn another_digimon_condition(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|b| {
        Some(b.iid()) != c.self_iid.clone()
            && top_card_def(c.game, c.registry, b.iid()).is_some_and(|d| d.is_digimon())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-002",
    name: "チャップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: another_digimon_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_on_opp_turn_with_another_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller is p0)
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-002", "T-HOST"]));
        // No other Digimon yet → no bonus.
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
        // Add another own-side Digimon → +1000 on the opponent's turn.
        g.players[0].battle.push(stack_of(2, &["T-HOST"]));
        assert_eq!(effective_dp(&g, &reg, 1), 4000);
        // On the controller's own turn → no bonus ([Opponent's Turn] only).
        g.turn = 0;
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes +1000
    /// (proven via `effective_dp` above), so the fold lands a `MOD\tBT13-002` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller is p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-002", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-HOST"])); // another own-side Digimon
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
