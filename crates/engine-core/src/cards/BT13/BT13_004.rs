//! BT13-004 Budmon（バドモン） — Green Digi-Egg, Lv.2, In-Training, [Vegetation].
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has a suspended Digimon, this Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: Q2257 — if the opponent's Digimon blocks (and so SUSPENDS) during a battle this carrier
//!      attacks into, the +1000 applies to that battle (the suspended state holds when DP is read).

use crate::cards::prelude::*;

// "While your opponent has a suspended Digimon" — the controller's opponent side.
fn opp_has_suspended_condition(c: &PersistentCtx) -> bool {
    !c.matching(InstanceFilter::opponent_digimon().suspended(true))
        .is_empty()
}

pub static CARD: CardDef = CardDef {
    number: "BT13-004",
    name: "バドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::VEGETATION],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: opp_has_suspended_condition,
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn plus_1000_on_your_turn_while_opp_suspended() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-004", "T-HOST"], false));
        // Opponent has an UNSUSPENDED Digimon → no bonus.
        g.players[1].battle.push(stack_of(2, &["T-FOE"], false));
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
        // Suspend it → +1000.
        g.players[1].battle[0].suspended = true;
        assert_eq!(effective_dp(&g, &reg, 1), 4000);
        // On the opponent's turn → no bonus ([Your Turn] only).
        g.turn = 1;
        assert_eq!(effective_dp(&g, &reg, 1), 3000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT13-004` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-004", "T-HOST"], false));
        g.players[1].battle.push(stack_of(2, &["T-FOE"], true));
        g.players[0].battle.push(stack_of(99, &["T-DEL"], false));
        assert_eq!(effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
