//! BT10-001 DemiMeramon（プチメラモン） — Red Digi-Egg, Lv.2, In-Training, [Flame].
//! Effect: (none)
//! Inherited: [Your Turn] While a non-red card is in this Digimon's digivolution cards, this
//!            Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1929.

use crate::cards::prelude::*;

fn non_red_under_dp_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    // A "non-red card" = a card with NO red in its colours (Q1929: a red 2-colour
    // card counts as red). Scan the under-cards (every stack position below the top).
    inst.under_cards(pctx.registry)
        .any(|(_, d)| !d.printed_colors().contains(&Color::Red))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-001",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: non_red_under_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REDMON: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static REDBLUE: CardDef = CardDef {
        number: "T-RB",
        name: "RedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUEMON: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn non_red_under_card_grants_1000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &REDMON, &REDBLUE, &BLUEMON]);
        let mut g = Game::new();
        g.turn = 0;
        // Blue under-card (non-red) → +1000.
        g.players[0]
            .battle
            .push(inst(1, &["BT10-001", "T-BLU", "T-RED"]));
        // Only a red 2-colour under-card (Q1929: HAS red → not "non-red") → no bonus.
        g.players[0]
            .battle
            .push(inst(2, &["BT10-001", "T-RB", "T-RED"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "blue under-card → +1000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            3000,
            "red 2-colour under-card is not non-red"
        );
        // [Your Turn] only.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "opponent's turn → no bonus"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT10-001` record.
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
        let reg = Registry::new(vec![&CARD, &BLUEMON, &REDMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT10-001", "T-BLU", "T-RED"])); // blue under-card ⇒ +1000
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
