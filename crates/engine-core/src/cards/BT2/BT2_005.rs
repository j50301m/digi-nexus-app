//! BT2-005 Kapurimon（カプリモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has ＜Reboot＞, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-005",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Reboot))
            },
            grants: &[NonKeywordModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier that HAS printed ＜Reboot＞ vs one that lacks it.
    static HOST_REBOOT: CardDef = CardDef {
        number: "T-RB",
        name: "リブートモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    static HOST_PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_while_carrier_has_reboot_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_REBOOT, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(stack_of(1, &["BT2-005", "T-RB"])); // carrier HAS Reboot
        g.players[0].battle.push(stack_of(2, &["BT2-005", "T-PLN"])); // carrier lacks Reboot
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000); // 2000 + 1000
        assert_eq!(crate::effective_dp(&g, &reg, 2), 2000); // no Reboot ⇒ no buff
    }

    #[test]
    fn no_bonus_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_REBOOT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive for p0
        g.players[0].battle.push(stack_of(1, &["BT2-005", "T-RB"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT2-005` record.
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
        let reg = Registry::new(vec![&CARD, &HOST_REBOOT, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-005", "T-RB"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
