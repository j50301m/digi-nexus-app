//! BT3-074 MetalEtemon（メタルエテモン） — Black Digimon, Lv.6, DP 10000, play cost 12, Mega, [Cyborg], Virus.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: [Your Turn] This Digimon can't be blocked by your opponent's Digimon.
//!         [Opponent's Turn] This Digimon gets +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-074",
    name: "メタルエテモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[
        Persistent {
            // [Your Turn] This Digimon can't be blocked by your opponent's Digimon.
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unblockable)],
            },
        },
        Persistent {
            // [Opponent's Turn] This Digimon gets +2000 DP.
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // On the controller's own turn MetalEtemon is unblockable and has NO +2000 DP.
    #[test]
    fn your_turn_unblockable_no_dp_buff() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // controller (p0)'s turn
        g.players[0].battle.push(inst(1, &["BT3-074"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "no +2000 on your own turn"
        );
    }

    // On the opponent's turn MetalEtemon gets +2000 DP and is NOT unblockable.
    #[test]
    fn opponent_turn_dp_buff_not_unblockable() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // the opponent (p1)'s turn — p0 still controls MetalEtemon
        g.players[0].battle.push(inst(1, &["BT3-074"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "+2000 on the opponent's turn"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[0] contributes the Unblockable restriction
    /// (proven above), so the fold lands a `MOD\tBT3-074` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT3-074"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "the fold DOES contribute the restriction"
        );

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
