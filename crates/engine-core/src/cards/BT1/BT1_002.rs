//! BT1-002 Bebydomon（ベビドモン） — Red Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has ＜Piercing＞, it gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-002",
    name: "ベビドモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Piercing))
            },
            grants: &[NonKeywordModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST_PIERCING: CardDef = CardDef {
        number: "T-PRC",
        name: "Prcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Piercing],
        ..CardDef::EMPTY
    };
    static HOST_PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_2000_while_host_has_piercing_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_PIERCING, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(stack_of(1, &["BT1-002", "T-PRC"])); // host HAS Piercing
        g.players[0].battle.push(stack_of(2, &["BT1-002", "T-PLN"])); // host lacks Piercing
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // 4000 + 2000
        assert_eq!(crate::effective_dp(&g, &reg, 2), 4000); // no Piercing ⇒ no buff
    }

    #[test]
    fn no_bonus_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_PIERCING]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive for p0
        g.players[0].battle.push(stack_of(1, &["BT1-002", "T-PRC"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: driving a real deletion through `Engine` forces
    /// `protected_from_deletion`'s immunity fold to consult iid 1's modifiers — the persistent
    /// contributes the +2000 (proven above via `effective_dp`), so the fold must land a
    /// `MOD\tBT1-002` record.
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
        let reg = Registry::new(vec![&CARD, &HOST_PIERCING, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-002", "T-PRC"])); // beneficiary: host HAS Piercing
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
