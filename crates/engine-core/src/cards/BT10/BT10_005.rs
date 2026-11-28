//! BT10-005 Monimon（モニモン） — Black Digi-Egg, Lv.2, In-Training, [CRT]/[Twilight]/[Xros Heart].
//! Effect: (none)
//! Inherited: [All Turns] While this Digimon has [Twilight] in its traits, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn twilight_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt10_005::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-005",
    name: "モニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::CRT,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: twilight_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TWI: CardDef = CardDef {
        number: "T-TWI",
        name: "Twilightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn twilight_carrier_gets_1000_all_turns() {
        let reg = Registry::new(vec![&CARD, &TWI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-005", "T-TWI"])); // [Twilight] top → +1000
        g.players[0].battle.push(inst(2, &["BT10-005", "T-PL"])); // non-[Twilight] → no bonus
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "[Twilight] carrier +1000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            3000,
            "non-[Twilight] no bonus"
        );
        // [All Turns] — holds on the opponent's turn too.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "[All Turns] holds on opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT10-005` record.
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
        let reg = Registry::new(vec![&CARD, &TWI, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT10-005", "T-TWI"])); // [Twilight] top ⇒ +1000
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
