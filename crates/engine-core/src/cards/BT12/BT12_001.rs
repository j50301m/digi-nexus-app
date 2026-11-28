//! BT12-001 Gigimon（ギギモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! [Effect] (none)
//! [Inherited] [Your Turn] Add 1000 to the maximum your DP-based deletion effects can delete.
//! [Security] (none)
//! Q&A: Q2144 — such effects raise the numeric cap of a DP-based deletion ("delete ≤3000" → "≤4000").
//!      Q2145 — they do NOT raise a cap that references a Digimon's own DP (no fixed number shown).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-001",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 1000,
                scope: DpDeletionCapScope::YourEffects,
            }],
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // PROVIDER: with Gigimon buried as a digivolution card on the controller's stack, it contributes
    // +1000 to the DP-deletion cap on the controller's turn (Q2144), nothing on the opponent's turn.
    #[test]
    fn provider_raises_cap_by_1000_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT12-001", "T-TOP"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 1000,
                    scope: DpDeletionCapScope::YourEffects
                }
            )),
            "buried Gigimon grants +1000 to the DP-deletion cap on the controller's turn"
        );
        g.turn = 1;
        let mods_opp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_opp
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            "[Your Turn] provider contributes nothing on the opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes the DP-deletion cap bonus
    /// (proven via `collect_modifiers` above), so the fold lands a `MOD\tBT12-001` record.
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
        g.players[0].battle.push(inst(1, &["BT12-001", "T-TOP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .iter()
                .any(|m| matches!(
                    m,
                    Modifier::DpDeletionCapBonus {
                        amount: 1000,
                        scope: DpDeletionCapScope::YourEffects
                    }
                ))
        ); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
